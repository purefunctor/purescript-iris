import * as $foreign from "./foreign.js";
export function example(dictionary) {
  return dictionary.example;
}
export function implementation(secondBDict) {
  return ($a) => ($b) => boolean;
}
export function exampleAB(firstADict) {
  return (secondBDict) => {
    return { example: ($a) => ($b) => boolean };
  };
}
export const boolean = $foreign["boolean"];
