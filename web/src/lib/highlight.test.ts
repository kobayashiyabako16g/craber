import { describe, expect, it } from "vitest";

import type { ForeignKey } from "@/types";

import type { Anchor } from "./anchors";
import { columns, table } from "./fixtures";
import { bakedNodes, litRelations, neighbourhood, toEdges } from "./graph";
import { decorateEdges, decorateNodes, type Highlight } from "./highlight";
import type { StepLit } from "./workflow";

const fk: ForeignKey = {
  columns: ["user_id"],
  refTable: { name: "users" },
  refTableId: "users",
  refColumns: ["id"],
  onDelete: "noAction",
  onUpdate: "noAction",
  cardinality: "manyToOne",
  optional: false,
};
/** orders → users, and products on its own. */
const tables = [
  table("users", { columns: columns("id"), pk: ["id"] }),
  table("orders", { columns: columns("user_id"), fks: [fk] }),
  table("products", { columns: columns("id"), pk: ["id"] }),
];
const relations = toEdges(tables, 0);
const nodes = bakedNodes(tables, new Map());
const anchors = new Map<string, Anchor>([
  ["orders:0", { source: "s", target: "t", sides: { source: "left", target: "right" } }],
]);
const none: ReadonlySet<string> = new Set();

type Focus = Extract<Highlight, { kind: "focus" }>;

function focusOn(selected: string | null, hovered: string | null = null): Focus {
  return {
    kind: "focus",
    selected,
    focus: neighbourhood(relations, selected),
    lit: litRelations(relations, [selected, hovered]),
  };
}

/** A search for `user`: it finds `users` by name and `orders` by a column. */
function searching(selected: string | null = null): Focus {
  return {
    ...focusOn(selected),
    matches: {
      tables: new Set(["users", "orders"]),
      columns: new Map([["orders", new Set(["user_id"])]]),
    },
  };
}

const step: StepLit = {
  access: new Map([["users", "write"]]),
  columns: new Map(),
  values: new Map(),
  edges: new Set(),
};

const byId = <T extends { id: string }>(items: T[]) => new Map(items.map((item) => [item.id, item]));

describe("decorateNodes", () => {
  it("dims nothing when nothing is selected or playing", () => {
    const drawn = decorateNodes(nodes, focusOn(null), none);
    expect(drawn.every((node) => node.className === undefined)).toBe(true);
  });

  it("dims what is outside a selection's neighbourhood, and marks the selection", () => {
    const drawn = byId(decorateNodes(nodes, focusOn("orders"), none));
    expect(drawn.get("orders")?.selected).toBe(true);
    expect(drawn.get("users")?.className).toBeUndefined();
    expect(drawn.get("products")?.className).toBe("craber-canvas-dimmed");
  });

  /** What the pointer lights stays readable inside a selection. */
  it("keeps a hovered table's relations lit inside another selection", () => {
    const drawn = byId(decorateNodes(nodes, focusOn("products", "orders"), none));
    expect(drawn.get("users")?.className).toBeUndefined();
    expect(drawn.get("users")?.data.related).toBe(true);
  });

  it("lets playback take over: only the step's tables are lit, and nothing is selected", () => {
    const drawn = byId(decorateNodes(nodes, { kind: "playback", step }, none));
    expect(drawn.get("users")?.data.access).toBe("write");
    expect(drawn.get("orders")?.className).toBe("craber-canvas-dimmed");
    expect([...drawn.values()].some((node) => node.selected)).toBe(false);
  });

  it("hides what is hidden, whatever else lights it", () => {
    const hidden = new Set(["users"]);
    expect(byId(decorateNodes(nodes, focusOn("users"), hidden)).get("users")?.hidden).toBe(true);
    expect(byId(decorateNodes(nodes, { kind: "playback", step }, hidden)).get("users")?.hidden).toBe(true);
  });
});

describe("decorateEdges", () => {
  it("lights a selected table's line and raises it above the bundle", () => {
    const [edge] = decorateEdges(relations, anchors, focusOn("orders"), none);
    expect(edge?.className).toContain("craber-edge-focus");
    expect(edge?.zIndex).toBe(1);
  });

  it("dims every other line while something is selected", () => {
    const [edge] = decorateEdges(relations, anchors, focusOn("products"), none);
    expect(edge?.className).toContain("craber-canvas-dimmed");
  });

  it("dims a line no step joins along during playback", () => {
    const [edge] = decorateEdges(relations, anchors, { kind: "playback", step }, none);
    expect(edge?.className).toContain("craber-canvas-dimmed");
  });

  it("names the marker for the face each end attached to", () => {
    const [edge] = decorateEdges(relations, anchors, focusOn(null), none);
    expect([edge?.markerStart, edge?.markerEnd]).toEqual(["craber-zero-many-left", "craber-one-only-right"]);
    expect([edge?.sourceHandle, edge?.targetHandle]).toEqual(["s", "t"]);
  });

  it("hides a line to a hidden table", () => {
    const [edge] = decorateEdges(relations, anchors, focusOn(null), new Set(["users"]));
    expect(edge?.hidden).toBe(true);
  });
});

describe("a search", () => {
  it("dims the tables it did not find and marks the rows it did", () => {
    const drawn = byId(decorateNodes(nodes, searching(), none));
    expect(drawn.get("users")?.className).toBeUndefined();
    expect(drawn.get("products")?.className).toBe("craber-canvas-dimmed");
    expect([...(drawn.get("orders")?.data.matchColumns ?? [])]).toEqual(["user_id"]);
  });

  it("gives way to a selection, which still shows what was found", () => {
    const drawn = byId(decorateNodes(nodes, searching("products"), none));
    expect(drawn.get("products")?.className).toBeUndefined();
    expect(drawn.get("users")?.className).toBe("craber-canvas-dimmed");
    expect(drawn.get("orders")?.data.matchColumns?.has("user_id")).toBe(true);
  });

  it("dims a line that leaves the tables it found", () => {
    const [kept] = decorateEdges(relations, anchors, searching(), none);
    expect(kept?.className).not.toBe("craber-canvas-dimmed");
    const onlyUsers: Focus = {
      ...focusOn(null),
      matches: { tables: new Set(["users"]), columns: new Map() },
    };
    const [left] = decorateEdges(relations, anchors, onlyUsers, none);
    expect(left?.className).toBe("craber-canvas-dimmed");
  });
});
