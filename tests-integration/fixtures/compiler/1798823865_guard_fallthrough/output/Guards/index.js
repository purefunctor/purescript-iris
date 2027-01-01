export function select(test) {
  return (yes) => {
    return (no) => {
      return (input) => {
        if (test(input)) {
          return yes(input);
        } else {
          return no(input);
        }
      };
    };
  };
}
