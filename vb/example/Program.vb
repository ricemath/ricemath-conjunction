Imports System.Globalization
Imports RiceMath.Conjunction

Module Example
    Sub Main()
        Dim first As New State(New Vec3(7000, 0, 0), New Vec3(0, 7.5, 0))
        Dim second As New State(New Vec3(7000.1, 0.5, -0.2), New Vec3(0, -7.4, 0.3))
        Dim covariance As New Cov3(1, 0, 0, 1, 0, 1)
        Dim approach As Approach = Conjunction.ClosestApproach(first, second)
        Dim plane As Encounter = Conjunction.EncounterPlane(first, second, covariance, covariance)
        Console.WriteLine("time: " & approach.T.ToString("G6", CultureInfo.InvariantCulture) & " s")
        Console.WriteLine("miss: " & approach.Miss.ToString("G6", CultureInfo.InvariantCulture) & " km")
        Console.WriteLine("Pc: " & Conjunction.PcFoster(plane, 0.3).ToString("G6", CultureInfo.InvariantCulture))
        Dim measured As MeasuredResult = Conjunction.PcFoster(
            New MeasuredEncounter(New Measured(3.0, 0.1), New Measured(0.0, 0.1), New Measured(4.0, 0.2), Measured.Exact(0.0), New Measured(1.0, 0.05)),
            New Measured(0.5, 0.01))
        Console.WriteLine("Pc with deviation: " & measured.Value.ToString("G6", CultureInfo.InvariantCulture) & " +/- " & measured.StdDev.ToString("G3", CultureInfo.InvariantCulture))
        Try
            Conjunction.NormalInterval(2.0, 1.0)
        Catch ex As ConjunctionException
            Console.WriteLine(ex.Kind.ToString() & " " & ex.Field)
        End Try
    End Sub
End Module
