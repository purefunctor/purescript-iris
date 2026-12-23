module Main where

import Data.Newtype (class Newtype)
import Data.Show (class Show)

newtype Wrapper = Wrapper Int
derive instance Show
derive newtype instance Newtype Wrapper
