module Main where

import Prelude

import Control.Monad.ST (ST, run)
import Control.Monad.ST.Uncurried as U
import Data.Array (concat)
import Effect (Effect)
import Effect.Console (logShow)

type Values = Array Int

collect :: forall r. Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> Values -> ST r Values
collect a b c d e f g h i j = pure (concat [ a, b, c, d, e, f, g, h, i, j ])

main :: Effect Unit
main = logShow (run do
  let
    f10 = U.runSTFn10 (U.mkSTFn10 collect)
    f9 = U.runSTFn9 (U.mkSTFn9 (f10 [ 1 ]))
    f8 = U.runSTFn8 (U.mkSTFn8 (f9 [ 2 ]))
    f7 = U.runSTFn7 (U.mkSTFn7 (f8 [ 3 ]))
    f6 = U.runSTFn6 (U.mkSTFn6 (f7 [ 4 ]))
    f5 = U.runSTFn5 (U.mkSTFn5 (f6 [ 5 ]))
    f4 = U.runSTFn4 (U.mkSTFn4 (f5 [ 6 ]))
    f3 = U.runSTFn3 (U.mkSTFn3 (f4 [ 7 ]))
    f2 = U.runSTFn2 (U.mkSTFn2 (f3 [ 8 ]))
    f1 = U.runSTFn1 (U.mkSTFn1 (f2 [ 9 ]))
  f1 [ 10 ])
