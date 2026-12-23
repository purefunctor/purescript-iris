module Main where

keep :: forall a b. a -> b -> a
keep a _ = a

increment :: Int -> Int
increment x = x

alpha :: Int -> Int
alpha = keep increment beta

beta :: Int -> Int
beta = \x -> alpha (increment x)

inferredAlpha = keep increment inferredBeta

inferredBeta = \x -> inferredAlpha (increment x)
