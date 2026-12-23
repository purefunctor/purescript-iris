module Main where

import Prelude

import Effect (Effect, forE, foreachE, untilE, whileE)
import Effect.Console (log)
import Effect.Ref as Ref
import Effect.Uncurried (EffectFn2, mkEffectFn2, runEffectFn2)
import Effect.Unsafe (unsafePerformEffect)

counted :: Int
counted = unsafePerformEffect do
  total <- Ref.new 0
  forE 0 5 \index -> Ref.modify_ (_ + index) total
  Ref.read total

addLogged :: EffectFn2 Int Int Int
addLogged = mkEffectFn2 \left right -> do
  log ("adding " <> show left <> " and " <> show right)
  pure (left + right)

main :: Effect Unit
main = do
  log ("counted " <> show counted)
  names <- Ref.new []
  foreachE [ "a", "b", "c" ] \name -> Ref.modify_ (_ <> [ name ]) names
  Ref.read names >>= show >>> log
  counter <- Ref.new 0
  whileE (map (_ < 3) (Ref.read counter)) (Ref.modify_ (_ + 1) counter)
  Ref.read counter >>= show >>> log
  untilE do
    value <- Ref.modify (_ + 10) counter
    pure (value > 40)
  Ref.read counter >>= show >>> log
  previous <- Ref.modify' (\value -> { state: value * 2, value: value }) counter
  current <- Ref.read counter
  log (show previous <> " then " <> show current)
  self <- Ref.newWithSelf \_ -> { count: 1 }
  record <- Ref.read self
  Ref.write (record { count = record.count + 1 }) self
  updated <- Ref.read self
  log ("self count " <> show updated.count)
  sum <- runEffectFn2 addLogged 3 4
  log (show sum)
