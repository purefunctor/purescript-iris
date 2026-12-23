module Main where

data Box a = Box a

infixl 4 type Apply as ?

data Apply f a = Apply (f ? a) (f a)

apply :: Box ? Int -> Apply Box Int
apply (Apply a _) = a
