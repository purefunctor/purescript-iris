module Main where

import Prelude

import Data.Newtype (class Newtype, unwrap)

data A x a = A (B x a) | Stop a
newtype B x a = B (A x a)

derive instance Newtype (B x a) _
derive instance Eq a => Eq (A x a)
derive instance Eq a => Eq (B x a)
derive instance Functor (A x)
derive instance Functor (B x)

increment :: A Array Int -> A Array Int
increment = map (_ + 1)

same :: A Array Int -> B Array Int -> Boolean
same a b = a == unwrap b
