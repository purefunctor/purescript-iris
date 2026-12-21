module Main where

import Prelude

import Control.Parallel (parOneOf, parTraverse)
import Data.Array (length, range)
import Data.Foldable (sum)
import Data.Int (toNumber)
import Effect (Effect)
import Effect.Aff (Milliseconds(..), delay, launchAff_)
import Effect.Class (liftEffect)
import Effect.Console (log)

main :: Effect Unit
main = launchAff_ do
  delayed <- parTraverse (\n -> delay (Milliseconds 5.0) $> n) (range 1 50000)
  liftEffect (log (show (sum delayed)))
  immediate <- parTraverse (\n -> delay (Milliseconds 0.0) $> n) (range 1 50000)
  liftEffect (log (show (length immediate)))
  winner <- parOneOf (map (\n -> delay (Milliseconds (toNumber (1000 + n))) $> n) (range 1 2000) <> [ delay (Milliseconds 3.0) $> 0 ])
  liftEffect (log ("winner " <> show winner))
  quick <- parOneOf [ delay (Milliseconds 0.0) $> "immediate", delay (Milliseconds 60000.0) $> "minute" ]
  liftEffect (log quick)
