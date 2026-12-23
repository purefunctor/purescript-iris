module Main where

import Data.Functor (class Functor)

newtype Wrapper a = Wrapper a
derive instance Functor (Wrapper _) Int
