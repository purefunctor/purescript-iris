module Main where

data Triple a b c = Triple a b c

data Pair a b = Pair a b

infixr 5 Pair as :|

constructorArgument :: Triple Int Int Int -> Int
constructorArgument (Triple 1 "a" _) = 0
constructorArgument _ = 1

constructorArguments :: Triple Int Int Int -> Int
constructorArguments (Triple true 1 "a") = 0
constructorArguments _ = 1

recordArgument :: Pair { x :: Int } Int -> Int
recordArgument (Pair { x: _, y: _ } _) = 0

operatorArgument :: Pair Int (Pair Int Int) -> Int
operatorArgument (_ :| "a" :| _) = 0
operatorArgument _ = 1
