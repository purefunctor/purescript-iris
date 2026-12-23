module Main where

class Super :: forall k. Type -> Constraint
class Super a

class SymbolSuper :: forall (k :: Symbol). Type -> Constraint
class SymbolSuper a

class (Super a, SymbolSuper a) <= Sub a
