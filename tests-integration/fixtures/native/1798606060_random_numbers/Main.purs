module Main where

import Prelude

import Data.Array as Array
import Data.Traversable (sequence)
import Data.Foldable (all, sum)
import Data.Int (toNumber)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Random (random, randomInt)

main :: Effect Unit
main = do
  numbers <- sequence (Array.replicate 1000 random)
  logShow (all (\number -> number >= 0.0 && number < 1.0) numbers)
  let mean = sum numbers / toNumber (Array.length numbers)
  logShow (mean > 0.4 && mean < 0.6)
  first <- random
  second <- random
  logShow (first /= second)
  integers <- sequence (Array.replicate 1000 (randomInt 1 3))
  logShow (Array.sort (Array.nub integers))
