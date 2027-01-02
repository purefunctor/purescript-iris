import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
export function sequence(send) {
  return (xs) => {
    return () => {
      const $length = xs.length;
      for (let $index = 0; $index < $length; $index++) {
        const i = xs[$index];
        let x;
        let y;
        if (i < (10 | 0)) {
          y = send(i);
        } else {
          const $argument = i + (1 | 0) | 0;
          y = send($argument);
        }
        const $argument$1 = y + (1 | 0) | 0;
        x = send($argument$1);
        const $argument$2 = x + (10 | 0) | 0;
        send($argument$2);
      }
      return Data_Unit.unit;
    };
  };
}
export function capture(flag) {
  return (make) => {
    return (send) => {
      return (finish) => {
        let $result;
        if (flag) {
          const $argument = make(1 | 0);
          $result = () => {
            return send($argument);
          };
        } else {
          const $argument$1 = make(2 | 0);
          $result = () => {
            return send($argument$1);
          };
        }
        return () => {
          $result();
          return finish();
        };
      };
    };
  };
}
