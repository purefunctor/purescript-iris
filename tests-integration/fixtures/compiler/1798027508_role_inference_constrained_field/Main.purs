module Main where

class Class a where
  member :: a

data Body a = Body (forall b. Class b => b -> a)

data Argument a = Argument (Class a => Int)
