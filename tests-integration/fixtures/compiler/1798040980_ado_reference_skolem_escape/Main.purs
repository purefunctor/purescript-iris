module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Ref (Ref)
import Effect.Ref as Ref

main :: Effect Unit
main = join ado
  (reference :: forall a. Ref (Array a)) <- Ref.new []
  in do
    Ref.write [ 1 ] reference
    text :: Array String <- Ref.read reference
    log (show text)
