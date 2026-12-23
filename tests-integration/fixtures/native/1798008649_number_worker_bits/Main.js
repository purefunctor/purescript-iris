export const sample = index => [NaN, NaN, -0, 0][index];
export const inspect = value => Number.isNaN(value) ? "NaN" : Object.is(value, -0) ? "-0" : "+0";
