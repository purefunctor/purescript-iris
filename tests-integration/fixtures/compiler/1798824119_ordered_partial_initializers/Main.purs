module Main where

import Prelude

import Library (curried, observe, pick)

flipped :: (Int -> Int -> Int) -> Int -> Int -> Int
flipped = flip curried

wrap :: (Int -> Int) -> Int -> Int -> Int
wrap f = flipped (\x y -> f (x - y))

partial :: Int -> Int -> Int
partial = wrap (_ + 1)

lookup :: Int -> Int
lookup = pick [ 10, 20, 30 ] (_ + 1)

strictElement :: Int -> Int
strictElement = pick [ 10, observe 20 ] (_ + 2)

strictArgument :: Int -> Int -> Int
strictArgument = wrap (add (observe 30))
