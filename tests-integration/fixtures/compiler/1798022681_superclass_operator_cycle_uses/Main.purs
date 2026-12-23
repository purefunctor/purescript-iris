module Main where

import Library (class Lift, type ($$), type ($@))

class Operand :: Type -> Constraint
class ((Operand $$ a)) <= Operand a

class Lifted :: Type -> Constraint
class ((Lift $@ Lifted) a) <= Lifted a

needOperand :: forall a. Operand a => a -> Int
needOperand _ = 0

useOperand :: forall a. Operand a => a -> Int
useOperand value = needOperand value

needLifted :: forall a. Lifted a => a -> Int
needLifted _ = 0

useLifted :: forall a. Lifted a => a -> Int
useLifted value = needLifted value
