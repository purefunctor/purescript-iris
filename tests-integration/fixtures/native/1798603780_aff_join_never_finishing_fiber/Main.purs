module Main where

import Prelude

import Effect (Effect)
import Effect.Aff (forkAff, joinFiber, launchAff_, never)
import Effect.Class (liftEffect)
import Effect.Console (log)

main :: Effect Unit
main = do
  launchAff_ do
    fiber <- forkAff never
    liftEffect (log "joining a fiber that never finishes")
    joinFiber fiber
  launchAff_ do
    first <- forkAff never
    second <- forkAff (joinFiber first)
    liftEffect (log "a join of a join")
    joinFiber second
  log "main returned"
