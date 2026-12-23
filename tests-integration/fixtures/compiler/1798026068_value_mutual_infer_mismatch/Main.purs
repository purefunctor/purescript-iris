module Main where

pong :: Int -> Int -> Int
pong a _ = a

alpha x = "a"
  where
  ignored = beta x

beta x = pong (alpha x) 0

betaFirst x = pong (alphaSecond x) 0

alphaSecond x = "a"
  where
  ignored = betaFirst x
