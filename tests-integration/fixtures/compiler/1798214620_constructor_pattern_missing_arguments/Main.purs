module Main where

data T = T Int Int

newtype N = N Int

f :: (Int -> T) -> Int
f (T a) = a

g (T a) = a

h :: (Int -> N) -> Int
h N = 1

i :: T -> Int
i (T a) = a

j :: (Int -> T) -> Int
j x = case x of
  T a -> a

k :: { x :: Int -> T } -> Int
k { x: T a } = a
