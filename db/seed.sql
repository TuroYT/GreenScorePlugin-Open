-- Jeu de données fictif pour l'environnement local (aucune donnée réelle).
-- Chargé après db/greenscoreweb_database.sql (qui fournit advice et equivalent).
-- Comptes de test : mot de passe "password123" pour tous.
USE greenscoreweb_database;

INSERT INTO `organisation` (`id`, `organisation_name`, `organisation_code`, `siret`) VALUES
(1, 'Exemple SARL', 'EXEMPLE01', '00000000000001'),
(2, 'Demo Corp', 'DEMO0002', NULL);

INSERT INTO `service` (`id`, `nom`, `id_organisation`) VALUES
(1, 'Développement', 1),
(2, 'Marketing', 1),
(3, 'Support', 2);

-- Hash bcrypt de « password123 », réservé à l'environnement local de développement.
SET @mot_de_passe_dev = '$2y$10$jLoQfi90VzRUpNrJxRkUrOycmH.OUYGeOho8GX9y2oI5Ax36D8dGO'; -- nosemgrep: generic.secrets.security.detected-bcrypt-hash.detected-bcrypt-hash

INSERT INTO `user` (`id`, `service_id`, `email`, `password`, `first_name`, `last_name`, `total_carbon_footprint`) VALUES
(1, 1, 'alice@example.test', @mot_de_passe_dev, 'Alice', 'Exemple', 12.5),
(2, 2, 'bob@example.test',   @mot_de_passe_dev, 'Bob', 'Demo', 4.2),
(3, 3, 'carol@example.test', @mot_de_passe_dev, 'Carol', 'Test', 0);

INSERT INTO `organisation_user` (`organisation_id`, `user_id`, `est_admin`) VALUES
(1, 1, 1),
(1, 2, 0),
(2, 3, 1);

INSERT INTO `monitored_website` (`user_id`, `url_domain`, `url_full`, `queries_quantity`, `carbon_footprint`, `data_transferred`, `resources`, `loading_time`, `country`, `creation_date`) VALUES
(1, 'example.com', 'https://example.com/', 12, 0.45, 1.2, '[]', 0.8, 'FR', '2026-03-01 10:00:00'),
(1, 'example.org', 'https://example.org/page', 30, 1.10, 3.4, '[]', 1.9, 'FR', '2026-03-02 14:30:00'),
(2, 'demo.test', 'https://demo.test/', 8, 0.20, 0.7, '[]', 0.5, 'DE', '2026-03-03 09:15:00'),
(2, 'demo.test', 'https://demo.test/about', 15, 0.38, 1.5, '[]', 1.1, 'DE', '2026-03-04 16:45:00');

INSERT INTO `user_equivalent` (`user_id`, `equivalent_id`) VALUES
(1, 1),
(2, 1);
