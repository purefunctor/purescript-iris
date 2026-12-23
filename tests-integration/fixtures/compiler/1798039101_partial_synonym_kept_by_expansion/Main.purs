module Main where

type Three a b c = a
infixl 6 type Three as +++

type Four a b c d = a

type Id a = a

type Apply f x = f x

type Both a b = Pair a b

data Pair a b = Pair

type Kept = Id (Three Int Int)

type KeptOperator = Id (Int +++ Int)

type KeptTwice = Both (Three Int Int) (Three Int String)

type KeptArgument = Id (Three (Three Int) Int)

type StillShort = Apply (Four Int Int) String

signature :: Id (Three Int Int) -> Int
signature _ = 1
