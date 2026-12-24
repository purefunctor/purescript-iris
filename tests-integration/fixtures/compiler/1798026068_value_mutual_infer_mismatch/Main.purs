module Main where

pong :: Int -> Int -> Int
pong a _ = a

alpha x = "a"
  where
  ignored = beta x

beta x = pong (alpha x) 0

first x = pong (second x) 0

second x = "a"
  where
  ignored = first x
