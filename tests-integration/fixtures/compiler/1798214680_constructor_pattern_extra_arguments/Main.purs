module Main where

data Z = Z

data T = T Int

data F = F (Int -> Int)

a (Z x) = x

b (T x y) = x

c (F x y) = x

d :: T -> Int
d (T x y) = x
