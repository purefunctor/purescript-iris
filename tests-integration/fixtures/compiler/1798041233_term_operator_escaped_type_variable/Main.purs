module Main where

rank :: (forall a. a -> a) -> Int
rank f = f 1

keep :: forall a. a -> a
keep a = a

infixl 5 keep as ?

prefix = \q -> keep rank q

operator = \q -> rank ? q
