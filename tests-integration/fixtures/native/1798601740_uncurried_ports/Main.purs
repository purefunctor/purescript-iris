module Main where

import Prelude

import Control.Monad.ST as ST
import Control.Monad.ST.Ref as STRef
import Control.Monad.ST.Uncurried (STFn2, mkSTFn2, runSTFn2)
import Data.Foldable (for_)
import Data.Function.Uncurried (Fn2, Fn3, mkFn2, mkFn3, runFn2, runFn3)
import Effect (Effect)
import Effect.Console (log)
import Effect.Uncurried (EffectFn2, mkEffectFn2, runEffectFn2)

combiners :: Array (Fn2 Int Int Int)
combiners = map mkFn2 [ add, mul, \left right -> left - right * 2 ]

appliers :: Array (Fn2 Int Int Int -> Int)
appliers = map (\left -> \function -> runFn2 function left 3) [ 10, 20 ]

joiner :: Fn3 String String String String
joiner = mkFn3 \first second third -> first <> "-" <> second <> "-" <> third

loggers :: Array (EffectFn2 String Int Unit)
loggers = map mkEffectFn2
  [ \label value -> log (label <> " " <> show value)
  , \label value -> log (label <> " twice " <> show (value * 2))
  ]

adders :: forall r. Array (STFn2 (STRef.STRef r Int) Int r Unit)
adders = map mkSTFn2 [ \reference value -> void (STRef.modify (_ + value) reference) ]

accumulated :: Int
accumulated = ST.run do
  reference <- STRef.new 1
  for_ adders \adder -> for_ [ 5, 6, 7 ] \value -> runSTFn2 adder reference value
  STRef.read reference

main :: Effect Unit
main = do
  for_ combiners \combiner -> log (show (runFn2 combiner 6 7))
  for_ appliers \applier -> for_ combiners \combiner -> log (show (applier combiner))
  log (runFn3 joiner "a" "b" "c")
  for_ loggers \logger -> runEffectFn2 logger "value" 21
  log (show accumulated)
