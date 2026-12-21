module Main where

import Prelude

import Control.Monad.ST as ST
import Control.Monad.ST.Internal as STInternal
import Control.Monad.ST.Ref as STRef
import Data.Array as Array
import Data.Function.Uncurried (Fn0, mkFn0, runFn0)
import Data.Traversable (traverse, traverse_)
import Effect (Effect, foreachE, forE, untilE, whileE)
import Effect.Console (log)
import Effect.Ref as Ref

delayed :: Fn0 (Effect Unit)
delayed = mkFn0 \_ -> log "delayed effect ran"

constant :: Fn0 Int
constant = mkFn0 \_ -> 42

runners :: Array (Fn0 Int -> Int)
runners = [ runFn0, \function -> runFn0 function + 1 ]

each :: forall a. Array a -> (a -> Effect Unit) -> Effect Unit
each = foreachE

loopFrom :: Int -> Int -> (Int -> Effect Unit) -> Effect Unit
loopFrom = forE

stSum :: Array Int -> Int
stSum values = ST.run do
  references <- traverse STRef.new values
  total <- STRef.new 0
  let foreach = STInternal.foreach
  foreach references \reference -> do
    value <- STRef.read reference
    void (STRef.modify (_ + value) total)
  let for = STInternal.for
  for 0 3 \index -> STRef.modify (_ + index) total
  STRef.read total

main :: Effect Unit
main = do
  runFn0 delayed
  log (show (map (_ $ constant) runners))
  refs <- traverse Ref.new [ 1, 2, 3 ]
  traverse_ (Ref.modify_ (_ * 10)) refs
  values <- traverse Ref.read refs
  log (show values)
  let writes = Array.zipWith Ref.write [ 7, 8, 9 ] refs
  traverse_ identity writes
  traverse Ref.read refs >>= show >>> log
  let modifies = map (Ref.modify' \state -> { state: state + 1, value: state * 2 }) refs
  doubled <- traverse identity modifies
  log (show doubled)
  each [ "a", "b", "c" ] log
  loopFrom 2 5 \index -> log (show index)
  counter <- Ref.new 0
  let loop = whileE
  loop (map (_ < 3) (Ref.read counter)) (Ref.modify_ (_ + 1) counter)
  let until = untilE
  until (Ref.modify (_ + 1) counter <#> (_ >= 6))
  Ref.read counter >>= show >>> log
  log (show (stSum [ 4, 5, 6 ]))
