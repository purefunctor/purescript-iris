module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref as Ref

class Same a b | a -> b, b -> a where
  convert :: a -> b

instance Same a a where
  convert value = value

functionalDependency :: Effect Unit
functionalDependency = do
  cell <- Ref.new Nothing
  let
    write :: forall a. a -> Effect Unit
    write value = Ref.write (Just (convert value)) cell
  write 1
  write "text"
