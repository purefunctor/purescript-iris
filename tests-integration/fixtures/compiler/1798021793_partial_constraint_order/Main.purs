module Main where

class A a where
  a :: a -> Int

class B a where
  b :: a -> Int

join :: Int -> Int -> Int
join left _ = left

inCase x y = join (a x) (join (case y of 0 -> 1) (b x))

inEquation 0 y = a y
