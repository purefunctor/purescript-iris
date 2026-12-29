import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function state(action) {
  return (done, s) => action(Data_Function_Uncurried.runFn2(done))(s);
}
export function resume(action) {
  return (done) => {
    return (s) => {
      return action(Data_Function_Uncurried.mkFn2(done), s);
    };
  };
}
export function step(first) {
  return (next) => {
    return (done, s) => {
      const done$1 = Data_Function_Uncurried.runFn2(done);
      return first(Data_Function_Uncurried.mkFn2((s1) => {
        return (a) => {
          const action = next(a);
          return action(Data_Function_Uncurried.mkFn2(done$1), s1);
        };
      }), s);
    };
  };
}
export function read(done, s) {
  return done(s, s);
}
export function write(n) {
  return (done, s) => done(n, Data_Unit.unit);
}
export function advance(done, s) {
  const done$1 = Data_Function_Uncurried.runFn2(done);
  return read(Data_Function_Uncurried.mkFn2((s1) => {
    return (a) => {
      const n = a + (1 | 0) | 0;
      const done$2 = Data_Function_Uncurried.runFn2(Data_Function_Uncurried.mkFn2(done$1));
      return Data_Function_Uncurried.mkFn2((s1$1) => {
        return (a$1) => {
          const done$3 = Data_Function_Uncurried.runFn2(Data_Function_Uncurried.mkFn2(done$2));
          return read(Data_Function_Uncurried.mkFn2((s1$2) => {
            return (a$2) => {
              const n$1 = a$2 + (2 | 0) | 0;
              return Data_Function_Uncurried.mkFn2(done$3)(n$1, Data_Unit.unit);
            };
          }), s1$1);
        };
      })(n, Data_Unit.unit);
    };
  }), s);
}
