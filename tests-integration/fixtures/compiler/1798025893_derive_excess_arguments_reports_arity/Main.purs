module Main where

import Data.Eq (class Eq)
import Data.Show (class Show)

data Opaque = Opaque

data Box = Box Opaque
derive instance Eq Box Int
derive instance Show Box Int
derive newtype instance Eq Box Int
