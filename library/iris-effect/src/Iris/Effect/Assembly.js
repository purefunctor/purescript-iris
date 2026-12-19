export const insert = (label) => (value) => (record) => ({ ...record, [label]: value });

export const union = (left) => (right) => ({ ...right, ...left });
