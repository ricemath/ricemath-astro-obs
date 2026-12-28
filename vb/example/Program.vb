Imports RiceMath.AstroObs

Module Program
    Sub Main()
        Console.WriteLine("Airmass: " & AstroObsLib.AirmassPlaneParallel(0.0))
        Try
            AstroObsLib.AirmassPlaneParallel(-1.0)
        Catch ex As AstroObsException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field)
        End Try
    End Sub
End Module
