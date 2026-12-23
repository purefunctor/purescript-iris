module Main where

import Prelude
import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref (Ref)
import Effect.Ref as Ref

main :: Effect Unit
main = first Nothing
  where
  first m = second m

  second Nothing = do
    cell <- Ref.new []
    first (Just cell)
  second (Just (r :: forall a. Ref (Array a))) =
    Ref.write [ 1 ] r
