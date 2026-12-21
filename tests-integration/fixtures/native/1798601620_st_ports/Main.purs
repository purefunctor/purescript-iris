module Main where

import Prelude

import Control.Monad.ST (ST)
import Control.Monad.ST as ST
import Control.Monad.ST.Ref as STRef
import Data.Array as Array
import Effect (Effect)
import Effect.Console (log)
import Effect.Unsafe (unsafePerformEffect)

sumTo :: Int -> Int
sumTo limit = ST.run do
  total <- STRef.new 0
  ST.for 0 limit \index -> STRef.modify (_ + index) total
  STRef.read total

collatz :: Int -> Int
collatz start = ST.run do
  value <- STRef.new start
  steps <- STRef.new 0
  ST.while (map (_ /= 1) (STRef.read value)) do
    current <- STRef.read value
    _ <- STRef.write (if current `mod` 2 == 0 then current / 2 else 3 * current + 1) value
    STRef.modify (_ + 1) steps
  STRef.read steps

joined :: Array String -> String
joined names = ST.run do
  result <- STRef.new ""
  ST.foreach names \name -> void (STRef.modify (_ <> name) result)
  STRef.read result

counters :: forall r. STRef.STRef r Int -> Array (ST r Int)
counters reference = map (\step -> map (_ * 10) (STRef.modify (_ + step) reference)) [ 1, 2, 3 ]

stored :: Int
stored = ST.run do
  reference <- STRef.new 0
  results <- STRef.new []
  ST.foreach (counters reference) \action -> do
    value <- action
    void (STRef.modify (_ <> [ value ]) results)
  values <- STRef.read results
  pure (Array.length values * 1000 + Array.foldl (+) 0 values)

effects :: Array (Effect String)
effects = [ pure "first", map (_ <> "!") (pure "second") ]

main :: Effect Unit
main = do
  log (show (sumTo 10))
  log (show (collatz 27))
  log (joined [ "a", "b", "c" ])
  log (show stored)
  log (show (map unsafePerformEffect effects))
