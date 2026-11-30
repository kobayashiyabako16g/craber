import { describe, expect, it } from "vitest";

import { columns, table } from "./fixtures";
import type { ColumnRef, Step, Touch } from "@/types";
import { stepLit, stepTarget, valueLabel } from "./workflow";
import { toEdges } from "./graph";

const users = table("users", { schema: "public", columns: columns("id"), pk: ["id"] });
const orders = table("orders", {
  schema: "public",
  columns: columns("id", "user_id"),
  pk: ["id"],
  fks: [
    {
      columns: ["user_id"],
      refTable: { schema: "public", name: "users" },
      refTableId: "public.users",
      refColumns: ["id"],
      onDelete: "noAction",
      onUpdate: "noAction",
      cardinality: "manyToOne",
      optional: false,
    },
  ],
});
const relations = toEdges([users, orders], 20);

/** A touch as `flows.json` carries one: the name the SQL wrote, and the node
 *  `craber-core` resolved it to — none for a table the diagram does not have. */
function touch(name: string, access: Touch["access"], over: Partial<Touch> = {}): Touch {
  const tableId = { users: "public.users", orders: "public.orders" }[name];
  return { table: { name }, ...(tableId ? { tableId } : {}), access, columns: [], values: [], ...over };
}

/** One end of a join, resolved the same way. */
function end(name: "users" | "orders", column: string): ColumnRef {
  return { table: { name }, tableId: `public.${name}`, column };
}

const select: Step = {
  kind: "select",
  sql: "SELECT …",
  touches: [
    touch("users", "read", { columns: ["id"] }),
    touch("orders", "read", { columns: ["user_id"] }),
  ],
  joins: [
    {
      // Written the other way round from the foreign key, as SQL often is.
      left: end("users", "id"),
      right: end("orders", "user_id"),
    },
  ],
};

describe("stepLit", () => {
  it("lights the node each name was resolved to", () => {
    const lit = stepLit(select, relations);
    expect([...lit.access]).toEqual([
      ["public.users", "read"],
      ["public.orders", "read"],
    ]);
    expect([...(lit.columns.get("public.orders") ?? [])]).toEqual(["user_id"]);
  });

  it("lights the relationship a join runs along, either way round", () => {
    const lit = stepLit(select, relations);
    expect(lit.edges.size).toBe(1);
    expect([...lit.edges]).toEqual(relations.map((edge) => edge.id));
  });

  it("lights no relationship for a join no foreign key backs", () => {
    const step: Step = {
      ...select,
      joins: [
        {
          left: end("users", "id"),
          right: end("orders", "id"),
        },
      ],
    };
    expect(stepLit(step, relations).edges.size).toBe(0);
  });

  it("keeps the strongest access when a table is touched twice", () => {
    const step: Step = {
      kind: "update",
      sql: "UPDATE …",
      touches: [
        touch("orders", "read"),
        touch("orders", "write", { columns: ["id"] }),
      ],
      joins: [],
    };
    expect(stepLit(step, relations).access.get("public.orders")).toBe("write");
  });

  it("lights nothing for a table the diagram does not have", () => {
    const step: Step = {
      kind: "delete",
      sql: "DELETE …",
      touches: [touch("coupons", "delete")],
      joins: [],
    };
    expect(stepLit(step, relations).access.size).toBe(0);
  });
});

describe("stepTarget", () => {
  it("is the table written, not the first one read", () => {
    const step: Step = {
      kind: "insert",
      sql: "INSERT …",
      touches: [
        touch("orders", "read"),
        touch("archive", "write"),
      ],
      joins: [],
    };
    expect(stepTarget(step)).toBe("archive");
  });

  it("is the first table for a read-only step", () => {
    expect(stepTarget(select)).toBe("users");
  });
});

describe("stepLit's values", () => {
  const update: Step = {
    kind: "update",
    sql: "UPDATE orders SET total = 59.80 WHERE id = 100 AND total > 0",
    touches: [
      touch("orders", "write", {
        columns: ["total", "id"],
        values: [
          { column: "total", kind: "filter", text: "> 0" },
          { column: "total", kind: "set", text: "59.80" },
          { column: "id", kind: "filter", text: "= 100" },
        ],
      }),
    ],
    joins: [],
  };

  it("groups values by node and column, what is set before the conditions", () => {
    const orders = stepLit(update, relations).values.get("public.orders");
    expect(orders?.get("total")?.map(valueLabel)).toEqual(["← 59.80", "> 0"]);
    expect(orders?.get("id")?.map(valueLabel)).toEqual(["= 100"]);
  });

  it("has no entry for a table without values", () => {
    expect(stepLit(select, relations).values.size).toBe(0);
  });
});
