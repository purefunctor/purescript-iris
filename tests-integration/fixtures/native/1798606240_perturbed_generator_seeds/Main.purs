module Main where

import Prelude

import Data.Foldable (for_)
import Data.Number (infinity, nan)
import Effect (Effect)
import Effect.Console (logShow)
import Random.LCG (mkSeed, unSeed)
import Test.QuickCheck.Gen (evalGen, perturbGen, stateful)

perturbed :: Number -> Int
perturbed number = evalGen (perturbGen number seed) { newSeed: mkSeed 1, size: 10 }
  where
  seed = stateful \state -> pure (unSeed state.newSeed)

main :: Effect Unit
main = do
  for_ [ 0.0, -0.0, 1.0, -1.0, 0.1, 16777217.0, 16777219.0 ] \number ->
    logShow (perturbed number)
  for_ [ 1.0e-45, 1.0e-46, 3.4028235e38, 3.4028236e38, -1.0e300, infinity, nan ] \number ->
    logShow (perturbed number)
