module Main where

type Three a b c = a
infixl 6 type Three as +++

type Apply f x = f x

data Pair a b = Pair

data Proxy a = Proxy

class Consume a where
  consume :: a -> Int

prefix :: (Three Int String) Boolean
prefix = 1

nested :: ((Three Int) String) Boolean
nested = 1

operator :: (Int +++ String) Boolean
operator = 1

section :: ((+++) Int String) Boolean
section = 1

oversaturated :: (Three Pair String Boolean) Int String
oversaturated = Pair

newtype Field = Field ((Three Int String) Boolean)

field :: Field
field = Field 1

instance Consume ((Int +++ a) a) where
  consume value = value

consumed :: Int
consumed = consume 1

data Kinded (a :: (Three Type Type) Type) = Kinded

kinded :: Kinded Int
kinded = Kinded

later :: (Later Int) String
later = 1

type Later a b = a

type Short = (Three Int) String

type Argument = (Proxy) (Three Int String)

mismatched :: (Three Int String) Boolean
mismatched = "text"
