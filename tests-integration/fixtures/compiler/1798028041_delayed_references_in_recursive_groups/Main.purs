module Main where

data Nat = Zero | Succ Nat

class Even a where
  even :: a -> Boolean

equationEven :: Nat -> Boolean
equationEven Zero = true
equationEven (Succ n) = lambdaOdd n

lambdaOdd :: Nat -> Boolean
lambdaOdd = \n -> case n of
  Zero -> false
  Succ m -> equationEven m

whereEven :: Nat -> Boolean
whereEven n = isEven n
  where
  isEven = case _ of
    Zero -> true
    Succ m -> isOdd m
  isOdd = \m -> case m of
    Zero -> false
    Succ k -> isEven k

letEven :: Nat -> Boolean
letEven =
  let
    isEven Zero = true
    isEven (Succ m) = isOdd m
    isOdd Zero = false
    isOdd (Succ m) = isEven m
  in
    isEven

instance Even Nat where
  even = \n -> case n of
    Zero -> true
    Succ m -> instanceOdd m

instanceOdd :: Nat -> Boolean
instanceOdd = \n -> case n of
  Zero -> false
  Succ m -> even m
