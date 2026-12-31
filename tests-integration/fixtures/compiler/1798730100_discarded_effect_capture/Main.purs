module Main where

import Prelude

import Effect (Effect)

capture :: (Int -> Int) -> Int -> Effect Int
capture f n =
  let x = (f <$> f) n
  in do
    _ <- pure (\_ -> x)
    pure n
