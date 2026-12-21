export function select($record) {
  if (Array.isArray($record.letters) && $record.letters.length === 1) {
    const letter = $record.letters[0];
    const token = $record.token;
    return {
      token,
      letter
    };
  }
  const token$1 = $record.token;
  return {
    token: token$1,
    letter: "x"
  };
}
