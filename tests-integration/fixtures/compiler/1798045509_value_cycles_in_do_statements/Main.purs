module Main where

import Prelude

import Effect (Effect)

bound :: Effect Int
bound = do
  n <- bound
  pure (n + 1)

discarded :: Effect Unit
discarded = do
  discarded
  pure unit
