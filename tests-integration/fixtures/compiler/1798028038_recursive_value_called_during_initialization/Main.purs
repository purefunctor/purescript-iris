module Main where

alpha :: Int
alpha = beta 1

beta :: Int -> Int
beta = \_ -> alpha
