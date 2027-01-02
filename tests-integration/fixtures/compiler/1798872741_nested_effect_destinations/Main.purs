module Main where

import Prelude

import Effect (Effect, foreachE)
import Effect.Uncurried (EffectFn1, runEffectFn1)

sequence :: EffectFn1 Int Int -> Array Int -> Effect Unit
sequence send xs = foreachE xs \i -> do
  x <- do
    y <- if i < 10 then runEffectFn1 send i else runEffectFn1 send (i + 1)
    runEffectFn1 send (y + 1)
  void (runEffectFn1 send (x + 10))

capture :: Boolean -> (Int -> Array Int) -> EffectFn1 (Array Int) Int -> Effect Unit -> Effect Unit
capture flag make send finish = do
  void (if flag then runEffectFn1 send (make 1) else runEffectFn1 send (make 2))
  finish
