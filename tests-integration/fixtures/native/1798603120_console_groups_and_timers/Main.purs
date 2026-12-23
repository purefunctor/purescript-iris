module Main where

import Prelude

import Effect (Effect)
import Effect.Console as Console

main :: Effect Unit
main = do
  Console.clear
  Console.log "top"
  Console.group "outer"
  Console.log "inside outer"
  Console.info "first line\nsecond line"
  Console.groupCollapsed "inner"
  Console.debug "inside inner"
  Console.groupEnd
  Console.log "back in outer"
  Console.groupEnd
  Console.groupEnd
  Console.log "top again"
  Console.timeLog "missing"
  Console.warn "warned"
