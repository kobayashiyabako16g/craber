import type { Table } from "@/types";

/**
 * Every table by its `id`, which is also its node id on the canvas.
 *
 * The id is the file's own — `craber-core` writes it, along with what each
 * foreign key's `refTableId` and each workflow step's `tableId` resolved to —
 * so nothing here works out which table a name means. One table per id, the
 * first: `craber-core` drops a later definition of the same table before
 * `schema.json` is written, and this keeps the same one if a hand-edited file
 * has both.
 */
export function tableIndex(tables: Table[]): ReadonlyMap<string, Table> {
  const byId = new Map<string, Table>();
  for (const table of tables) {
    if (!byId.has(table.id)) byId.set(table.id, table);
  }
  return byId;
}

/** Column names that are part of the primary key. */
export function primaryKeyColumns(table: Table): ReadonlySet<string> {
  return new Set(table.pk);
}

/** Column names that participate in any foreign key. */
export function foreignKeyColumns(table: Table): ReadonlySet<string> {
  return new Set(table.fks.flatMap((fk) => fk.columns));
}

/**
 * Column names that a unique index covers on its own. A composite unique index
 * `(tenant_id, email)` makes neither column unique, so it is not counted.
 */
export function uniqueColumns(table: Table): ReadonlySet<string> {
  return new Set(
    table.indexes.flatMap((index) => (index.unique && index.columns.length === 1 ? index.columns : [])),
  );
}
