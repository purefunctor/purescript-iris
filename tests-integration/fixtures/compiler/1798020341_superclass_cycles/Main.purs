module Main where

class Same :: Type -> Constraint
class Same a <= Same a

class Growing :: Type -> Constraint
class Growing (Array a) <= Growing a

class Second a <= First a
class Third a <= Second a
class First a <= Third a

class Parent a where
  parent :: forall b. Child b => a -> b -> Int

class Parent a <= Child a
