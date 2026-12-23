module Main where

data Box a = Box a

type Keep r ignored = forall b. r -> b -> r

wrap :: forall a. Box a -> Keep a Int
wrap boxed = wrap boxed

kept :: Box (Keep Int Int)
kept = Box (\x _ -> x)

monomorphic :: Int -> String -> Int
monomorphic x _ = x

accepted = wrap kept monomorphic "s"
