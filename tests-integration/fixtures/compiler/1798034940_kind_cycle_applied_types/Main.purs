module Main where

data Left :: Right Int -> Type
data Left a = Left

data Right :: Left Int -> Type
data Right a = Right

data Uses = Uses (Left Int) (Right Int)
