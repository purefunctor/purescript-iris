module Main where

import Prelude

import Data.Array (concat)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Uncurried as U

type Values = Array Int

collect :: Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Effect Values
collect a b c d e f g h i j = pure (concat [ a, b, c, d, e, f, g, h, i, j ])

main :: Effect Unit
main = do
  let
    f10 = U.runEffectFn10 (U.mkEffectFn10 collect)
    f9 = U.runEffectFn9 (U.mkEffectFn9 (f10 [ 1 ]))
    f8 = U.runEffectFn8 (U.mkEffectFn8 (f9 [ 2 ]))
    f7 = U.runEffectFn7 (U.mkEffectFn7 (f8 [ 3 ]))
    f6 = U.runEffectFn6 (U.mkEffectFn6 (f7 [ 4 ]))
    f5 = U.runEffectFn5 (U.mkEffectFn5 (f6 [ 5 ]))
    f4 = U.runEffectFn4 (U.mkEffectFn4 (f5 [ 6 ]))
    f3 = U.runEffectFn3 (U.mkEffectFn3 (f4 [ 7 ]))
    f2 = U.runEffectFn2 (U.mkEffectFn2 (f3 [ 8 ]))
    f1 = U.runEffectFn1 (U.mkEffectFn1 (f2 [ 9 ]))
  logShow =<< f1 [ 10 ]
