module Main where

import Library (class Lift, type ($$), type ($@))

class Operand :: Type -> Constraint
class ((Operand $$ a)) <= Operand a

class Lifted :: Type -> Constraint
class ((Lift $@ Lifted) a) <= Lifted a

class Base :: Type -> Constraint
class Base a

class Acyclic :: Type -> Constraint
class ((Lift $@ Base) a) <= Acyclic a
