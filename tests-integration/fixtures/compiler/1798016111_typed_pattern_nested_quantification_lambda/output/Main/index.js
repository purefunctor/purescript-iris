export function withRecord(record) {
  return record.function("ok");
}
export const result = withRecord({ function: (value) => value });
