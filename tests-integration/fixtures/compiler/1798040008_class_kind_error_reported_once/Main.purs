module Main where

data Unary a = Unary

class ResultUnbound :: Type -> k
class ResultUnbound a

class ResultPartial :: Type -> Unary
class ResultPartial a

class ResultRow :: Type -> (x :: Type)
class ResultRow a

class ParameterPartial :: Unary -> Type
class ParameterPartial a
