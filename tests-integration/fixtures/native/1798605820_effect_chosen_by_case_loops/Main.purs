module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

prune :: Maybe Int -> Ref.Ref Int -> Effect Unit
prune limit counter = loop
  where
  loop = case limit of
    Nothing -> pure unit
    Just most -> do
      value <- Ref.modify (_ + 1) counter
      when (value < most) loop

countdown :: Boolean -> Ref.Ref Int -> Effect Int
countdown active counter = loop
  where
  loop =
    if active then do
      value <- Ref.modify (_ - 1) counter
      if value > 0 then loop else pure value
    else pure 100

main :: Effect Unit
main = do
  limit <- Ref.new (Just 5) >>= Ref.read
  active <- Ref.new true >>= Ref.read
  counter <- Ref.new 0
  prune limit counter
  prune Nothing counter
  Ref.read counter >>= logShow
  countdown active counter >>= logShow
  countdown (not active) counter >>= logShow
