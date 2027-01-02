module Main where

import Prelude

import Data.Array (length, range)

opaque :: Int
opaque = length (range 1 3)

class Test a where
  check :: a -> Int

direct :: Int
direct = check 5

instance testInt :: Test Int where
  check 0 = direct
  check _ = 19

class Guard a where
  guard :: a -> Int -> Int

guarded :: Int
guarded = guard opaque 1

instance guardInt :: Guard Int where
  guard a b = if a == 0 then guarded else a + b

class Both a where
  left :: a -> Int -> Int
  right :: a -> Int -> Int

instance bothInt :: Both Int where
  left a b = if a == 0 then initialRight else a + b
  right a b = if a == 0 then initialLeft else a * b

initialLeft :: Int
initialLeft = left opaque 1

initialRight :: Int
initialRight = right opaque 5

class Seed a where
  seed :: a

class Step a where
  step :: a -> a -> a

instance seedInt :: Seed Int where
  seed = step opaque 1

instance stepInt :: Step Int where
  step a b = if a == 0 then seed else a + b

isEven :: Int -> Boolean
isEven 0 = true
isEven n = odd (n - 1)

isOdd :: Int -> Boolean
isOdd 0 = false
isOdd n = even (n - 1)

class Parity a where
  even :: a -> Boolean
  odd :: a -> Boolean

instance parityInt :: Parity Int where
  even = isEven
  odd = isOdd

newtype Counter = Counter Int

class Count a where
  count :: a -> Int

instance countCounter :: Count Counter where
  count (Counter 0) = total
  count (Counter n) = n

total :: Int
total = count (Counter 3) + count (Counter 4)
