module Main where

data P a = P

f :: forall a. :: P a => P a
f = P

g :: P Int
g = f
