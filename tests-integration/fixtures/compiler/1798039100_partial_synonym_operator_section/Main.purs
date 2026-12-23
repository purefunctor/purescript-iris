module Main where

type Three a b c = a
infixl 6 type Three as +++

type Apply f x = f x

data Pair a b = Pair
infixr 5 type Pair as \/

data Proxy a = Proxy

type Bare = (+++)

type Short = (+++) Int Int

type InProxy = Proxy (+++)

type InPair = Pair ((+++) Int) String

type InOperator = (+++) Int \/ String

signature :: (+++) Int Int
signature = 1

type Data = (\/) Int String

full :: (+++) Int String Boolean
full = 1

applied :: Apply ((+++) Int String) Boolean
applied = 1
