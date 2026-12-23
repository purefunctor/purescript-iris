module Main where

keep :: forall a b. a -> b -> a
keep a _ = a

alpha :: Int -> Int
alpha = let alpha = \x -> x in keep alpha (\x -> beta x)

beta :: Int -> Int
beta = \x -> alpha x
