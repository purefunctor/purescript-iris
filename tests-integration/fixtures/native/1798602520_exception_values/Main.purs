module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (error, errorWithName, message, name)

main :: Effect Unit
main = do
  log (name (error "plain") <> " " <> message (error "plain"))
  log (name (errorWithName "custom" "ParseError") <> " " <> message (errorWithName "custom" "ParseError"))
  log (name (errorWithName "unnamed" "") <> " " <> message (errorWithName "unnamed" ""))
