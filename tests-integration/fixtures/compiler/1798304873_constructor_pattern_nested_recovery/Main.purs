module Main where

data Box a = Box a
data Triple a b c = Triple a b c

infixr 4 Triple as :&

nestedLambda = \(Box (Triple a b)) -> a
nestedCase x = case x of Box (a :& b) -> b
nestedEquation (Box (Triple a b)) = b

typedPrefix = \(Triple a b :: _) -> a
typedOperator = \(a :& b :: _) -> b

annotated :: Box (Int -> Triple Int Int Int) -> Int
annotated (Box (Triple a b)) = a
