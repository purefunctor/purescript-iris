module Main where

data Proxy a = Proxy

data Apply f a = Apply (f a)

type Pair a b = a Int

data Misspelt = Misspelt (Proxy WithMissing)

data WithMissing a = WithMissing Misspelt (Apply Missing a)

data Partial = Partial (Proxy Phantom) (Pair Phantom)

data Phantom a = Phantom Partial

class Super a

class Super (Pair WithClass) <= Class a where
  member :: a -> Proxy WithClass

data WithClass a = WithClass (forall b. Class b => b)

data Unscoped = Unscoped (Proxy WithFree)

data WithFree a = WithFree Unscoped (Apply f a)

type Hidden a = Apply Missing a

data Outer = Outer (Proxy WithHidden)

data WithHidden a = WithHidden Outer (Hidden a)
