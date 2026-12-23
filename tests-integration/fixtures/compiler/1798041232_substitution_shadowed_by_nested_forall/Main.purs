module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

constant :: forall a. a -> forall b. b -> a
constant a _ = a

constantProxy :: forall a. a -> forall k (b :: k). Proxy b -> a
constantProxy a _ = a

infixl 5 constant as &

prefix = constant constant "ignored"

operator = constant & "ignored"

polykinded = constantProxy constantProxy (Proxy :: Proxy Int)

applied :: Int
applied = constant constant "ignored" 1 true
