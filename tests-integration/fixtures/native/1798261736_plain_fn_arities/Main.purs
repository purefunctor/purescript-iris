module Main where

import Prelude

import Data.Array (concat)
import Data.Function.Uncurried as U
import Effect (Effect)
import Effect.Console (logShow)

type Values = Array Int

collect :: Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values
collect a b c d e f g h i j = concat [ a, b, c, d, e, f, g, h, i, j ]

main :: Effect Unit
main = do
  let
    f10 = U.runFn10 (U.mkFn10 collect)
    f9 = U.runFn9 (U.mkFn9 (f10 [ 1 ]))
    f8 = U.runFn8 (U.mkFn8 (f9 [ 2 ]))
    f7 = U.runFn7 (U.mkFn7 (f8 [ 3 ]))
    f6 = U.runFn6 (U.mkFn6 (f7 [ 4 ]))
    f5 = U.runFn5 (U.mkFn5 (f6 [ 5 ]))
    f4 = U.runFn4 (U.mkFn4 (f5 [ 6 ]))
    f3 = U.runFn3 (U.mkFn3 (f4 [ 7 ]))
    f2 = U.runFn2 (U.mkFn2 (f3 [ 8 ]))
    f1 = U.runFn1 (U.mkFn1 (f2 [ 9 ]))
    f0 = U.mkFn0 \_ -> f1 [ 10 ]
  logShow (U.runFn0 f0)
