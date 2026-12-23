module Main where

type Identity = forall a. a -> a

data Polymorphic = Polymorphic Identity

identity :: forall a. a -> a
identity value = value

field :: Polymorphic -> Int
field (Polymorphic (function :: Int -> Int)) = function 1

contravariant :: ((Int -> Int) -> Int) -> Int
contravariant (function :: Identity -> Int) = function identity
