import { describe, expect, it } from "vitest";

import { schemaSql, sqlFileName, tableDdl } from "./sql";
import { table } from "./fixtures";
import type { Schema } from "@/types";

const shop: Schema = {
  schemaVersion: 3,
  name: "shop",
  tables: [
    table("users", {
      columns: [
        { name: "id", dataType: "bigint", nullable: false },
        { name: "email", dataType: "text", nullable: false },
      ],
      pk: ["id"],
      indexes: [{ name: "users_email_key", columns: ["email"], unique: true }],
    }),
    table("orders", {
      columns: [
        { name: "id", dataType: "bigint", nullable: false },
        { name: "user_id", dataType: "bigint", nullable: true },
      ],
      pk: ["id"],
      fks: [
        {
          name: "orders_user_id_fkey",
          columns: ["user_id"],
          refTable: { name: "users" },
          refTableId: "users",
          refColumns: ["id"],
          onDelete: "cascade",
          onUpdate: "noAction",
          cardinality: "manyToOne",
          optional: true,
        },
      ],
    }),
  ],
  enums: [],
};

describe("schemaSql", () => {
  /**
   * A schema is a graph, so no table order puts every reference after its
   * target. Foreign keys go in a pass of their own at the end for that reason,
   * and this is the property that depends on it.
   */
  it("adds foreign keys after every table exists", () => {
    const sql = schemaSql(shop);
    const lastCreate = Math.max(sql.lastIndexOf("CREATE TABLE"), 0);
    expect(sql.indexOf("ADD CONSTRAINT")).toBeGreaterThan(lastCreate);
  });

  it("states the referential action the schema carries", () => {
    expect(schemaSql(shop)).toContain("ON DELETE CASCADE");
  });

  it("quotes identifiers the standard way whatever dialect they came from", () => {
    expect(schemaSql(shop)).toContain('"users"');
  });

  it("ends with exactly one newline", () => {
    const sql = schemaSql(shop);
    expect(sql.endsWith("\n")).toBe(true);
    expect(sql.endsWith("\n\n")).toBe(false);
  });

  it("writes something for a schema with no tables at all", () => {
    expect(schemaSql({ schemaVersion: 3, name: "empty", tables: [], enums: [] })).toContain("empty");
  });
});

describe("tableDdl", () => {
  it("writes one table with its indexes and the keys it declares", () => {
    const [users, orders] = shop.tables ?? [];
    expect(tableDdl(users!)).toBe(
      [
        'CREATE TABLE "users" (',
        '  "id" bigint NOT NULL,',
        '  "email" text NOT NULL,',
        '  PRIMARY KEY ("id")',
        ");",
        "",
        'CREATE UNIQUE INDEX "users_email_key" ON "users" ("email");',
      ].join("\n"),
    );
    expect(tableDdl(orders!)).toContain(
      'ALTER TABLE "orders"\n  ADD CONSTRAINT "orders_user_id_fkey" FOREIGN KEY ("user_id")',
    );
  });
});

describe("sqlFileName", () => {
  it("names the file after the schema", () => {
    expect(sqlFileName({ schemaVersion: 3, name: "shop", tables: [], enums: [] })).toBe("shop.sql");
  });

  /** The name comes from a filename or a database name, so it is not trusted. */
  it("strips what does not belong in a filename", () => {
    expect(sqlFileName({ schemaVersion: 3, name: "my shop/../db", tables: [], enums: [] })).toBe("my-shop-..-db.sql");
  });

  it("falls back rather than producing a bare extension", () => {
    expect(sqlFileName({ schemaVersion: 3, name: "///", tables: [], enums: [] })).toBe("schema.sql");
  });
});
