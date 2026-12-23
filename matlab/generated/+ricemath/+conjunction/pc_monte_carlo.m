function varargout = pc_monte_carlo(varargin)
% PC_MONTE_CARLO Collision probability from caller-supplied draws.
%   Relative state L and L/t; covariance: 36 row-major entries ordered
%   rx ry rz vx vy vz, blocks L^2, L^2/t and L^2/t^2. Radius uses L.
%   Normals: dimensionless standard normals, six per sample; alpha in (0,1).
%   Result: integer hits, samples; dimensionless pc, lo and hi.
%   Coverage needs independent draws. No RNG or covariance jitter.
%   Errors: invalid_input names relative, covariance, r, normals or alpha;
%   no_value means unrepresentable arithmetic; bad shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call( ...
        'pc_monte_carlo', [6, 36, 1, -1, 1], varargin{:});
end
