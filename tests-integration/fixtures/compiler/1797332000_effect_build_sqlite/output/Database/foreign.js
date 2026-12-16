import { DatabaseSync } from "node:sqlite";

export const open = path => () => new DatabaseSync(path);
export const close = database => () => database.close();

export const initialize = database => () => {
  database.exec("CREATE TABLE IF NOT EXISTS payments (order_id TEXT PRIMARY KEY)");
};

export const markPaid = database => order => () => {
  database.prepare("INSERT INTO payments (order_id) VALUES (?)").run(order);
};

export const isPaid = database => order => () =>
  database.prepare("SELECT 1 FROM payments WHERE order_id = ?").get(order) !== undefined;
