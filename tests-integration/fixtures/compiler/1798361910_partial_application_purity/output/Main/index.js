import * as Library from "../Library/index.js";
export const partial = Library.pair(3 | 0);
export const foreignPartial = Library.collect(4 | 0)(5 | 0);
export const strict = Library.collect(Library.observe(7 | 0))(8 | 0);
export const saturated = Library.observe(9 | 0);
