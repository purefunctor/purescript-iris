module Main where

import Prelude

import Effect (Effect)
import Effect.Aff (Aff, launchAff_)
import Effect.Class (liftEffect)
import Effect.Class.Console (logShow)
import Effect.Ref as Ref

count :: Int -> Aff Int
count limit = do
  counter <- liftEffect (Ref.new 0)
  let
    loop = do
      value <- liftEffect (Ref.modify (_ + 1) counter)
      if value < limit then loop else pure value
  loop

main :: Effect Unit
main = do
  limit <- Ref.new 4 >>= Ref.read
  launchAff_ (count limit >>= logShow)
