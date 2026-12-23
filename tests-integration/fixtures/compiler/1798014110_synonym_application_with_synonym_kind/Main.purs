module Main where

data Maybe a = Nothing | Just a

type Constructor = Type -> Type

type Apply :: Constructor
type Apply = Maybe

applied :: Apply Int
applied = Nothing
