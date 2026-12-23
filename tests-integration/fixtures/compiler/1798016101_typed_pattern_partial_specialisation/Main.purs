module Main where

import Data.Semigroup ((<>))
import Data.Show (class Show, show)

type Specialised = forall b. Int -> b -> String

showFirst :: forall a b. Show a => a -> b -> String
showFirst value _ = show value

synonym :: String
synonym = case showFirst of
  (function :: Specialised) -> function 1 true <> function 2 "text"

literal :: String
literal = case showFirst of
  (function :: forall b. Int -> b -> String) -> function 1 true <> function 2 "text"

type Transformation f = forall a. f a -> f a

keep :: forall a. a -> a
keep value = value

parameterised :: Array Int
parameterised = case keep of
  (function :: Transformation Array) -> function [1]
