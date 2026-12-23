module Main where

data Maybe a = Nothing | Just a

shadowed value
  | Just value <- value = value
  | _ <- value = 0

sequential value
  | Just value <- value, Just value <- value = value
  | _ <- value = 0

punned a
  | { a } <- { a: a } = a
