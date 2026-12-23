module Main where

data Polymorphic (f :: forall k. k -> Type) = Polymorphic

data First a = First Second

data Second = Second (Polymorphic First)
