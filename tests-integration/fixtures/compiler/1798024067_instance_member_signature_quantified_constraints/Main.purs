module Main where

class Parent a where
  parent :: a

class Parent a <= Child a where
  child :: a

instance Parent Int where
  parent = 5

instance Child Int where
  child = 6

class Handler a where
  handle :: Parent Int => forall b. Child b => a -> b -> b

data Reordered = Reordered

instance Handler Reordered where
  handle :: forall c. Child c => Parent Int => Reordered -> c -> c
  handle _ _ = child

data Superclass = Superclass

instance Handler Superclass where
  handle :: forall c. Parent c => Superclass -> c -> c
  handle _ _ = parent

reordered :: Int
reordered = handle Reordered 0

superclass :: Int
superclass = handle Superclass 0
