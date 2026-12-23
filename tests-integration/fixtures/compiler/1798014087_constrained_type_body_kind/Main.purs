module Main where

data Maybe a = Nothing | Just a

class Show a

constrainedConstructor :: Show Int => Maybe
constrainedConstructor = constrainedConstructor

constrainedSymbol :: Show Int => "text"
constrainedSymbol = constrainedSymbol

data Holder = Holder (Show Int => Maybe)

constrainedVariable :: forall a. Show Int => a
constrainedVariable = constrainedVariable

constrainedType :: Show Int => Maybe Int
constrainedType = constrainedType
