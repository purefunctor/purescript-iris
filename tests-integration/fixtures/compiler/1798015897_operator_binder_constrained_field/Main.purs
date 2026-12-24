module Main where

data Opaque = Opaque
data Needs a b = Needs (Show a => a -> String) b

infixr 6 Needs as :*:

class Show a where
  show :: a -> String

unwrap :: Needs Opaque Int -> Opaque -> String
unwrap (function :*: _) = function

invent :: Needs Opaque Int -> Opaque -> String
invent (_ :*: _) = show
