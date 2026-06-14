import { BrowserRouter, Routes, Route } from 'react-router-dom';
import Layout from './components/Layout';
import Bookshelf from './pages/Bookshelf';
import EntityPage from './pages/EntityPage';
import Timeline from './pages/Timeline';
import Reader from './pages/Reader';
import Settings from './pages/Settings';

function App() {
  return (
    <BrowserRouter>
      <Layout>
        <Routes>
          <Route path="/" element={<Bookshelf />} />
          <Route path="/entities/:bookId" element={<EntityPage />} />
          <Route path="/timeline/:bookId" element={<Timeline />} />
          <Route path="/reader/:bookId" element={<Reader />} />
          <Route path="/settings" element={<Settings />} />
        </Routes>
      </Layout>
    </BrowserRouter>
  );
}

export default App;
