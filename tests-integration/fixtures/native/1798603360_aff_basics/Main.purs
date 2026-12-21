module Main where

import Prelude

import Effect (Effect)
import Effect.Aff (Milliseconds(..), delay, launchAff_)
import Effect.Class (liftEffect)
import Effect.Console (log)

main :: Effect Unit
main = launchAff_ do
  liftEffect (log "start")
  delay (Milliseconds 10.0)
  liftEffect (log "end")
