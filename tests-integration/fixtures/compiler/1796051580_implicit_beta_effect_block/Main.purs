module Main where

import Prelude

import Effect (Effect)
import Effect.Ref as Ref

record :: forall a. Show a => a -> Effect String
record value = do
  log <- Ref.new ""
  let
    write :: forall b. Show b => b -> Effect Unit
    write entry = Ref.modify_ (_ <> show entry) log

    announce :: Show Int => Effect Unit
    announce = Ref.modify_ (_ <> show 1) log
  write [ value ]
  announce
  Ref.read log
