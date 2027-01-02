export function fields(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      const run = row.run;
      return run(value);
    };
  };
}
export function whole(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const record = $scrutinee;
      const run = row.run;
      return run(record.n);
    };
  };
}
export function otherInput(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = n;
      const run = row.run;
      return run(value);
    };
  };
}
export function computed(n) {
  return (test) => {
    return (row) => {
      const $scrutinee = { n };
      const $scrutinee$1 = test(n);
      if ($scrutinee.n === (0 | 0)) {
        const flag = $scrutinee$1;
        if (flag) {
          if (flag) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      return row.run(value);
    };
  };
}
export function erased(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = n;
      const run = row.run;
      return run(value);
    };
  };
}
export function guarded(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      return row.run(value);
    };
  };
}
