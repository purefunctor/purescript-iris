module Main where

import Prelude

import Data.Foldable (product, sum)
import Override (less)
import Strict as Strict

directions :: forall a. (a -> a -> Boolean) -> a -> a -> Array Boolean
directions op x y = [ op x y, op y x, op x x ]

ascending :: Array Boolean
ascending = directions (<) 3 7

inclusive :: Array Boolean
inclusive = directions (>=) "a" "z"

floating :: Number -> Array Boolean
floating n = directions (>) n 0.0

newtype Reverse = Reverse Int

derive newtype instance Eq Reverse

instance Ord Reverse where
  compare (Reverse x) (Reverse y) = compare y x

descending :: Array Boolean
descending = directions (<) (Reverse 3) (Reverse 7)

partial :: Int -> Int -> Boolean
partial x = apply (<) x
  where
  apply op y = op y

overridden :: Array Boolean
overridden = less

both :: Array Boolean
both = directions (&&) true false

either :: Array Boolean
either = directions (||) false true

andThen :: (Int -> Boolean) -> Boolean
andThen f = Strict.run (&&) false f

orElse :: (Int -> Boolean) -> Boolean
orElse f = Strict.orElse f

lessLoop :: Int -> Int -> Int
lessLoop limit i = Strict.whenLess i limit \_ -> lessLoop limit (i + 1)

addLoop :: Int -> Int -> Int
addLoop limit i = Strict.whenPositive (-i) limit \_ -> addLoop limit (i + 1)

bothLoop :: Int -> Int -> Int
bothLoop limit i = Strict.whenBoth (i < limit) true \_ -> bothLoop limit (i + 1)

genericLoop :: (Unit -> Boolean) -> Int -> Int -> Int
genericLoop f limit i = Strict.whenGeneric identity (i < limit) f \_ -> genericLoop f limit (i + 1)

ordered :: (Int -> Boolean) -> Boolean
ordered f = Strict.ordered f

total :: (Int -> Int) -> Int
total read = sum [ read 7, read 2, read 3 ]

multiply :: Array Int -> Int
multiply = product
