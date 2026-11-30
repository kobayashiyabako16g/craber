import { describe, expect, it } from "vitest";

import type { ForeignKey } from "@/types";
import {
  anchorColumns,
  cardinalityLabel,
  endCounts,
  endKinds,
  litRelations,
  neighbourhood,
  relationshipsOf,
  toEdges,
} from "./graph";
import { columns, table } from "./fixtures";
import { tableIndex } from "./schema";

/**
 * A declared key that `craber-core` resolved to `users`, with the two facts that
 * decide how it is drawn left at the defaults it gives them.
 */
function fk(over: Partial<ForeignKey> = {}): ForeignKey {
  return {
    columns: ["user_id"],
    refTable: { name: "users" },
    refTableId: "users",
    refColumns: ["id"],
    onDelete: "noAction",
    onUpdate: "noAction",
    cardinality: "manyToOne",
    optional: false,
    ...over,
  };
}

/** Every combination of the two facts `endKinds` reads. */
describe("endKinds", () => {
  it("draws many at the referencing end of a many-to-one", () => {
    expect(endKinds(fk()).source).toBe("zero-many");
  });

  it("draws at most one at the referencing end of a one-to-one", () => {
    expect(endKinds(fk({ cardinality: "oneToOne" })).source).toBe("zero-one");
  });

  it("requires a parent when the key's own columns are not nullable", () => {
    expect(endKinds(fk({ optional: false })).target).toBe("one-only");
  });

  it("allows no parent when the key is optional", () => {
    expect(endKinds(fk({ optional: true })).target).toBe("zero-one");
  });

  /**
   * The referenced end turns on `optional` alone and the referencing end on
   * `cardinality` alone. Stated because reading one of the two facts at the
   * wrong end is the mistake that still draws a plausible diagram.
   */
  it("reads each end from its own fact", () => {
    const optionalOneToOne = endKinds(fk({ cardinality: "oneToOne", optional: true }));
    expect(optionalOneToOne).toEqual({ source: "zero-one", target: "zero-one" });
  });
});

describe("cardinalityLabel", () => {
  it("reads a many-to-one from whichever end is asking", () => {
    expect(cardinalityLabel("manyToOne", "from")).toBe("n:1");
    expect(cardinalityLabel("manyToOne", "to")).toBe("1:n");
  });

  it("reads the same from both ends of a one-to-one", () => {
    expect(cardinalityLabel("oneToOne", "from")).toBe("1:1");
    expect(cardinalityLabel("oneToOne", "to")).toBe("1:1");
  });
});

describe("toEdges", () => {
  /** `orders.user_id` → `users.id`, with the key's own facts overridable. */
  function edge(over: Partial<ForeignKey> = {}) {
    const tables = [
      table("users", { columns: columns("id"), pk: ["id"] }),
      table("orders", { columns: columns("id", "user_id"), fks: [fk(over)] }),
    ];
    const [relation] = toEdges(tables, 0);
    if (!relation) throw new Error("orders.user_id did not resolve to users");
    return relation;
  }

  it("carries the key's cardinality", () => {
    expect(edge().data?.cardinality).toBe("manyToOne");
    expect(edge({ cardinality: "oneToOne" }).data?.cardinality).toBe("oneToOne");
  });

  it("is keyed by table and key index, joining the rows the key names", () => {
    const relation = edge();
    expect(relation.id).toBe("orders:0");
    expect([relation.data?.sourceColumn, relation.data?.targetColumn]).toEqual(["user_id", "id"]);
  });

  /**
   * A composite key is one line, attached at its first pair — but it joins all
   * of them, and only reading the first used to light, list and match half a
   * relationship.
   */
  it("keeps every pair of a composite key, and anchors on the first", () => {
    const tables = [
      table("users", { columns: columns("tenant_id", "id"), pk: ["tenant_id", "id"] }),
      table("orders", {
        columns: columns("tenant_id", "user_id"),
        fks: [fk({ columns: ["tenant_id", "user_id"], refColumns: ["tenant_id", "id"] })],
      }),
    ];
    const edges = toEdges(tables, 0);
    expect(edges[0]?.data?.joins).toEqual([
      { source: "tenant_id", target: "tenant_id" },
      { source: "user_id", target: "id" },
    ]);
    expect([edges[0]?.data?.sourceColumn, edges[0]?.data?.targetColumn]).toEqual(["tenant_id", "tenant_id"]);

    const lit = litRelations(edges, ["orders", null]);
    expect([...(lit.columns.get("orders") ?? [])]).toEqual(["tenant_id", "user_id"]);
    expect([...(lit.columns.get("users") ?? [])]).toEqual(["tenant_id", "id"]);

    const [listed] = relationshipsOf("orders", edges, tableIndex(tables));
    expect([listed?.from, listed?.to]).toEqual(["orders.(tenant_id, user_id)", "users.(tenant_id, id)"]);
  });

  it("attaches to the node's middle when a column is not one the node draws", () => {
    expect(edge({ columns: ["ghost"] }).data?.sourceColumn).toBe("");
  });

  it("skips a key that resolved to no table", () => {
    const dangling = fk({ refTable: { name: "ghost" }, refTableId: null });
    expect(toEdges([table("orders", { fks: [dangling] })], 0)).toEqual([]);
  });

  it("routes a self-reference orthogonally, and everything else as a curve", () => {
    const tables = [table("users", { columns: columns("id", "user_id"), pk: ["id"], fks: [fk()] })];
    const [loop] = toEdges(tables, 30);
    expect(loop?.type).toBe("smoothstep");
    expect(loop?.pathOptions).toEqual({ offset: 30 });
    expect(edge().type).toBe("relation");
  });
});

describe("litRelations", () => {
  /** users ← orders, users ← sessions, and products unrelated to either. */
  const tables = [
    table("users", { columns: columns("id"), pk: ["id"] }),
    table("orders", { columns: columns("user_id"), fks: [fk()] }),
    table("sessions", { columns: columns("user_id"), fks: [fk()] }),
    table("products", { columns: columns("id"), pk: ["id"] }),
  ];
  const edges = toEdges(tables, 0);

  it("lights nothing when no table is selected or hovered", () => {
    const lit = litRelations(edges, [null, null]);
    expect(lit.edges.size).toBe(0);
    expect(lit.tables.size).toBe(0);
  });

  it("lights a table's relationships, their far ends, and the rows they join", () => {
    const lit = litRelations(edges, [null, "orders"]);
    expect([...lit.edges]).toEqual(["orders:0"]);
    expect([...lit.tables].sort()).toEqual(["orders", "users"]);
    expect([...(lit.columns.get("orders") ?? [])]).toEqual(["user_id"]);
    expect([...(lit.columns.get("users") ?? [])]).toEqual(["id"]);
  });

  it("lights the selected and the hovered table together", () => {
    const lit = litRelations(edges, ["orders", "sessions"]);
    expect([...lit.edges].sort()).toEqual(["orders:0", "sessions:0"]);
    expect(lit.tables.has("products")).toBe(false);
  });
});

describe("relationships, read off the edges", () => {
  /** users ← orders, users ← users (a self-reference), products alone. */
  const tables = [
    table("users", { columns: columns("id", "user_id"), pk: ["id"], fks: [fk()] }),
    table("orders", { columns: columns("user_id"), fks: [fk()] }),
    table("products", { columns: columns("id"), pk: ["id"] }),
  ];
  const edges = toEdges(tables, 0);

  it("anchors only the rows a drawn relationship joins", () => {
    const anchors = anchorColumns(tables, edges);
    expect([...(anchors.get("users") ?? [])].sort()).toEqual(["id", "user_id"]);
    expect([...(anchors.get("orders") ?? [])]).toEqual(["user_id"]);
    expect(anchors.get("products")?.size).toBe(0);
  });

  it("lists a table's keys and the keys pointing at it, the self-reference once", () => {
    const listed = relationshipsOf("users", edges, tableIndex(tables));
    expect(listed.map((r) => [r.direction, r.other, r.from, r.to, r.cardinality])).toEqual([
      ["out", "users", "users.user_id", "users.id", "n:1"],
      ["in", "orders", "orders.user_id", "users.id", "1:n"],
    ]);
    expect(new Set(listed.map((r) => r.id)).size).toBe(listed.length);
  });

  it("takes a table and its neighbours as the neighbourhood", () => {
    expect([...(neighbourhood(edges, "orders") ?? [])].sort()).toEqual(["orders", "users"]);
    expect(neighbourhood(edges, null)).toBeNull();
  });

  it("counts rows from the referencing end", () => {
    expect(endCounts("manyToOne")).toEqual(["n", "1"]);
    expect(endCounts("oneToOne")).toEqual(["1", "1"]);
  });
});
