module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

choose :: Int -> Boolean
choose value = unsafePerformEffect do
  log "chosen"
  pure (value > 0)

repeat :: Int -> Ref.Ref Int -> Effect Unit
repeat seed counter = loop
  where
  loop =
    if choose seed then do
      value <- Ref.modify (_ + 1) counter
      when (value < seed) loop
    else pure unit

main :: Effect Unit
main = do
  seed <- Ref.new 3 >>= Ref.read
  counter <- Ref.new 0
  repeat seed counter
  Ref.read counter >>= logShow
