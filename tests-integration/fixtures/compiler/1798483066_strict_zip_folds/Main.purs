module Main where

import Prelude

import Data.Array as Array

every :: (Int -> Int -> Boolean) -> Array Int -> Array Int -> Boolean
every f xs ys = Array.all identity (Array.zipWith f xs ys)

some :: (Int -> Int -> Boolean) -> Array Int -> Array Int -> Boolean
some f xs ys = Array.any (\x -> x) (Array.zipWith f xs ys)

custom :: (Int -> Boolean) -> (Int -> Int -> Int) -> Array Int -> Array Int -> Boolean
custom p f xs ys = Array.all p (Array.zipWith f xs ys)
