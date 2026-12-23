module Main where

import Data.Generic.Rep (class Generic)
import Data.Newtype (class Newtype)

data Unit = Unit
derive instance Generic Unit _ Int

newtype Wrapper = Wrapper Int
derive instance Newtype Wrapper _ Int
