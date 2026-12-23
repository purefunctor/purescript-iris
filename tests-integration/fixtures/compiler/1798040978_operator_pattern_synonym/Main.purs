module Main where

data Pair a b = Pair a b

infixr 5 Pair as :|

type Path = Array Int

prefixPattern (pair :: Pair Path String) = case pair of
  Pair path _ -> path

operatorPattern (pair :: Pair Path String) = case pair of
  path :| _ -> path

nestedOperatorPattern (pair :: Pair Path (Pair Path String)) = case pair of
  _ :| path :| _ -> path
