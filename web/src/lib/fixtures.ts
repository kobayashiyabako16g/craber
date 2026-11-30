import type { Table } from "@/types";

/**
 * A table as `schema.json` carries one, for the tests in this directory.
 *
 * Every array is there, as the file always writes them, and `id` is what
 * `craber-core` would have written — so a test states only the part of the
 * table it is about, and the code under test never meets a shape the file
 * cannot have.
 */
export function table(name: string, over: Partial<Table> = {}): Table {
  return {
    id: over.schema ? `${over.schema}.${name}` : name,
    name,
    columns: [],
    indexes: [],
    pk: [],
    fks: [],
    ...over,
  };
}

/** Columns by name alone, of a type no test here reads. */
export function columns(...names: string[]): Table["columns"] {
  return names.map((name) => ({ name, dataType: "bigint", nullable: false }));
}
