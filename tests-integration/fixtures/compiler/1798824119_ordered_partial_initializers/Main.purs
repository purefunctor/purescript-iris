module Main where

import Prelude

import Data.Array (length)
import Library (curried, eager, observe, pick)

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

inertCallbacks :: Array (Int -> Int)
inertCallbacks = [ pick [ 3 ] identity, pick [ 4 ] identity ]

eagerCallbacks :: Array (Int -> Int)
eagerCallbacks = [ eager 40, eager 50 ]

inertLength :: Int
inertLength = length inertCallbacks

eagerLength :: Int
eagerLength = length eagerCallbacks
