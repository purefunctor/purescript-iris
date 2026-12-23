module Main where

class Parent :: forall k. Constraint
class Parent where
  parent :: Int -> Int

instance Parent where
  parent a = a

class Child :: forall j k. Constraint
class Parent <= Child where
  child :: Int -> Int

instance Child where
  child a = parent a

useParent :: Child => Int
useParent = parent 1

main :: Int
main = useParent
