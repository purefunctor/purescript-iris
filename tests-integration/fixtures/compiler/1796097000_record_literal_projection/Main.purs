module Main where

import Prelude

simple :: Int -> Int
simple x = { negated: -x, value: x, scaled: \y -> y * x, listed: [ x + 1 ] }.value

nested :: Int -> Int
nested x = { outer: { inner: x, other: 1 }, flag: true }.outer.inner

projectedCall :: Int -> String
projectedCall x = { rendered: show x, raw: x }.rendered

discardedOperators :: Int -> Int -> Int
discardedOperators x y = { quotient: x / y, remainder: x `mod` y, value: x }.value
