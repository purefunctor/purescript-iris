module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Console (log)
import Effect.Ref (Ref)
import Effect.Ref as Ref

newEmpty :: forall a. Effect (Ref (Maybe a))
newEmpty = Ref.new Nothing

main :: Effect Unit
main = do
  (reference :: forall a. Ref (Maybe a)) <- newEmpty
  Ref.write (Just 1) reference
  text :: Maybe String <- Ref.read reference
  log (show text)

validMonomorphic :: Effect (Maybe Int)
validMonomorphic = do
  (reference :: Ref (Maybe Int)) <- newEmpty
  Ref.write (Just 1) reference
  Ref.read reference

validPolymorphic :: Effect (Array (forall a. a -> a)) -> Effect Int
validPolymorphic effect = do
  (_ :: Array (forall a. a -> a)) <- effect
  pure 1
