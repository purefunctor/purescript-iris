module Main where

import Prelude

import Data.Either (Either)
import Data.Foldable (class Foldable, foldMap)
import Data.Maybe (Maybe)

collapse :: forall f a. Foldable f => Monoid a => f a -> a
collapse = foldMap identity

optionalText :: Maybe String -> String
optionalText = collapse

resultText :: Either Int String -> String
resultText = collapse

optionalArray :: Maybe (Array Int) -> Array Int
optionalArray = collapse

applied :: Maybe String -> String
applied value = collapse value

mapped :: Array (Maybe String) -> Array (Maybe String) -> Array String
mapped left right = map collapse left <> map collapse right
