import { describe, expect, it } from "vitest";

import { table } from "./fixtures";
import { foreignKeyColumns, primaryKeyColumns, tableIndex, uniqueColumns } from "./schema";
import type { Table } from "@/types";

describe("key columns", () => {
  it("reads the primary key, and tolerates a table without one", () => {
    expect([...primaryKeyColumns({ ...table("users"), pk: ["id"] })]).toEqual(["id"]);
    expect([...primaryKeyColumns(table("users"))]).toEqual([]);
  });

  it("collects every column of every foreign key, composite ones included", () => {
    const orders: Table = table("orders", {
      fks: [
        {
          columns: ["tenant_id", "user_id"],
          refTable: { name: "users" },
          refColumns: ["tenant_id", "id"],
          onDelete: "noAction",
          onUpdate: "noAction",
          cardinality: "manyToOne",
          optional: false,
        },
      ],
    });
    expect([...foreignKeyColumns(orders)].sort()).toEqual(["tenant_id", "user_id"]);
  });

  it("counts a column as unique only when a unique index covers it alone", () => {
    const users: Table = table("users", {
      indexes: [
        { columns: ["email"], unique: true },
        { columns: ["tenant_id", "handle"], unique: true },
        { name: "users_name_idx", columns: ["name"], unique: false },
      ],
    });
    expect([...uniqueColumns(users)]).toEqual(["email"]);
    expect([...uniqueColumns(table("users"))]).toEqual([]);
  });
});

describe("tableIndex", () => {
  /** The rule `normalize` applies on the Rust side, so an id means the same
   *  table in both. */
  it("keeps the first of two tables with one name", () => {
    const first = { ...table("users"), comment: "first" };
    const known = tableIndex([first, table("users")]);
    expect(known.size).toBe(1);
    expect(known.get("users")).toBe(first);
  });
});
