module Main where

import Prelude

import Data.Generic.Rep (class Generic)
import Data.Show.Generic (genericShow)

data Tree = Leaf | Node Tree Tree

derive instance Generic Tree _

instance Show Tree where
  show = genericShow

data Base = Base

instance Semigroup Base where
  append = const (\_ value -> value) (mempty :: Base)

instance Monoid Base where
  mempty = Base <> Base
