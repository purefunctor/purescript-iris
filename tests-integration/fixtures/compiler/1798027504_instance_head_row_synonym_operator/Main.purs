module Main where

type Apply :: (Row Type -> Row Type) -> Row Type -> Row Type
type Apply f r = f r

infixr 0 type Apply as +

type Field r = (x :: Int | r)
type Same r = ( | r )

class Labelled (r :: Row Type)
class Variable (r :: Row Type)

instance Labelled (Field + ())
instance Variable (Same + r)
