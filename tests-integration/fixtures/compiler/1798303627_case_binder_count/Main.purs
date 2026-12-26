module Main where

short :: Int -> Int -> Int
short x y = case x, y of
  a -> a

long :: Int -> Int
long x = case x of
  a, b -> a

mixed x y = case x, y of
  true -> 1
  false, a, b -> b
  _, a -> a
