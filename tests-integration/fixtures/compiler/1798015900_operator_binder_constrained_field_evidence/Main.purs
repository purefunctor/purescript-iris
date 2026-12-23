module Main where

data Needs a b = Needs (Show a => a -> String) b

infixr 6 Needs as :*:

class Show a where
  show :: a -> String

instance Show Int where
  show _ = "int"

concrete :: Needs Int Int -> Int -> String
concrete (function :*: _) = function

given :: forall a. Show a => Needs a Int -> a -> String
given (function :*: _) = function

described :: String
described = concrete (show :*: 0) 1

annotated :: forall a. Show a => Needs a a -> String
annotated ((function :: Show a => a -> String) :*: value) = function value

printed :: String
printed = annotated (show :*: 1)
