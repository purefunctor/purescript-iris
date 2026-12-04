module Main where

import Prelude

simple :: Int -> Int
simple x = { negated: -x, value: x }.value

throughLet :: Int -> Int
throughLet x =
  let
    record = { value: x, label: "unused" }
  in
    record.value
