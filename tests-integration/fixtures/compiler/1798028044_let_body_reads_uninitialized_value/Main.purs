module Main where

alpha :: Int
alpha = beta one
  where
  one = 1

beta :: Int -> Int
beta = \_ -> alpha
