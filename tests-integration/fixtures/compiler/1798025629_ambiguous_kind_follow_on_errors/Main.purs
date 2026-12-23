module Main where

data Proxy a = Proxy

class Pair a b

type MissingArgument = forall a. Pair a => a -> Int

type NotInScope = forall a. Missing a -> Int

class Hole a where
  hole :: ?hole -> a
