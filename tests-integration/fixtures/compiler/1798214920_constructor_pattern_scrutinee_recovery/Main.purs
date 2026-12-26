module Main where

data Triple a b c = Triple a b c

infixr 4 Triple as :&

prefixLambda = \(Triple a b) -> a
operatorLambda = \(a :& b) -> a

prefixCase x = case x of Triple a b -> a
operatorCase x = case x of a :& b -> a
