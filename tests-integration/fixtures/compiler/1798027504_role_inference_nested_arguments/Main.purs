module Main where

data Phantom a = Phantom

foreign import data Nominal :: Type -> Type

data PhantomInNominal a = PhantomInNominal (Nominal (Phantom a))

data NominalInPhantom a = NominalInPhantom (Phantom (Nominal a))
