module Main where

import Prelude

import Data.Generic.Rep (class Generic)
import Data.Show.Generic (genericShow)

data Tree a = Leaf | Node a (Tree a)

derive instance Generic (Tree a) _

instance Show a => Show (Tree a) where
  show = genericShow

class Walk a where
  walk :: a -> Int

instance Walk Int where
  walk n = n

instance Walk a => Walk (Array a) where
  walk = helper

helper :: forall a. Array a -> Int
helper = const size

size :: Int
size = if false then walk [ 1 ] else 3
