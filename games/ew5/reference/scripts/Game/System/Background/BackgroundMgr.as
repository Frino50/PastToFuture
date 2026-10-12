package Game.System.Background
{
   import flash.events.MouseEvent;
   
   public class BackgroundMgr
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var cont_bg_back:*;
      
      private var cont_bg_front:*;
      
      private var cont_fog:*;
      
      private var backdrop:*;
      
      private var landscape:*;
      
      private var fog:*;
      
      private var fog_distance:int = 0;
      
      private var floor:int = 320;
      
      private var screen_width:int = 700;
      
      private var area_width:int = 3600;
      
      private var weather_effect:int = 0;
      
      private var _left_scroll_flag:* = false;
      
      private var _right_scroll_flag:* = false;
      
      private var _scroll_accel:Number = 1;
      
      private var _fog_move_x:int = 0;
      
      private var _counter_delay:int = 100;
      
      public function BackgroundMgr(param1:*, param2:*)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
         this.cont_bg_back = this.mGF.contBSCREEN;
         this.cont_bg_front = this.mGF.contBG;
         this.cont_fog = this.mGF.contFOG;
         this.area_width = 3600;
         this.fog_distance = 700;
      }
      
      public function destroy() : *
      {
         this.mGF.destroyObjectInContainer(this.mGF.contFILTER);
         this.scrollRemove();
         if(this.backdrop)
         {
            this.cont_bg_back.removeChild(this.backdrop);
            this.backdrop = null;
         }
         if(this.landscape)
         {
            this.cont_bg_front.removeChild(this.landscape);
            this.landscape = null;
         }
         if(this.fog)
         {
            this.cont_fog.removeChild(this.fog);
            this.fog = null;
         }
         this.cont_bg_back = null;
         this.cont_bg_front = null;
         this.bSys = null;
         this.mGF = null;
      }
      
      public function init() : *
      {
         this.fog = new fog_of_war_mc();
         this.cont_fog.addChild(this.fog);
         this.weather_effect = 0;
         this.scrollInit();
         this.setupBackground();
      }
      
      public function setLengthArea(param1:int = 3000) : *
      {
         this.area_width = param1;
      }
      
      public function setupBackground(param1:String = "forest", param2:int = 0) : *
      {
         if(this.landscape)
         {
            this.cont_bg_front.removeChild(this.landscape);
            this.landscape = null;
         }
         if(this.backdrop)
         {
            this.cont_bg_back.removeChild(this.backdrop);
            this.backdrop = null;
         }
         if(param1 == "forest")
         {
            this.landscape = new bg_forest_mc();
            this.backdrop = new back_forest_mc();
         }
         else if(param1 == "sand")
         {
            this.landscape = new bg_sand_mc();
            this.backdrop = new back_sand_mc();
         }
         else if(param1 == "ice")
         {
            this.landscape = new bg_ice_mc();
            this.backdrop = new back_ice_mc();
         }
         else if(param1 == "ruin")
         {
            this.landscape = new bg_ruin_mc();
            this.backdrop = new back_ruin_mc();
         }
         else if(param1 == "lava")
         {
            this.landscape = new bg_lava_mc();
            this.backdrop = new back_lava_mc();
         }
         else if(param1 == "village")
         {
            this.landscape = new bg_village_mc();
            this.backdrop = new back_village_mc();
         }
         if(Boolean(this.landscape) && Boolean(this.backdrop))
         {
            this.cont_bg_front.addChild(this.landscape);
            this.cont_bg_back.addChild(this.backdrop);
         }
         this.weather_effect = 0;
         if(param2 == 1)
         {
            this.weather_effect = 1;
         }
         else if(param2 == 2)
         {
            this.weather_effect = 2;
         }
         else if(param2 == 3)
         {
            this.weather_effect = 3;
         }
      }
      
      public function getFloorY(param1:int = 0) : int
      {
         return this.floor;
      }
      
      public function getLeftBorder() : int
      {
         return 0;
      }
      
      public function getRightBorder() : int
      {
         return this.area_width;
      }
      
      public function isInsideFog(param1:int = 0) : Boolean
      {
         if(param1 > this.fog_distance + 400 + this.fog.x)
         {
            return true;
         }
         return false;
      }
      
      private function scrollInit() : *
      {
         this.mGF.contSCROLL.x = 0;
         this.bSys.ui.scrollmap.left_scroll.addEventListener(MouseEvent.MOUSE_OVER,this.leftScrollOver,false,0,true);
         this.bSys.ui.scrollmap.left_scroll.addEventListener(MouseEvent.MOUSE_OUT,this.scrollOut,false,0,true);
         this.bSys.ui.scrollmap.right_scroll.addEventListener(MouseEvent.MOUSE_OVER,this.rightScrollOver,false,0,true);
         this.bSys.ui.scrollmap.right_scroll.addEventListener(MouseEvent.MOUSE_OUT,this.scrollOut,false,0,true);
      }
      
      private function scrollRemove() : *
      {
         this.bSys.ui.scrollmap.left_scroll.removeEventListener(MouseEvent.MOUSE_OVER,this.leftScrollOver);
         this.bSys.ui.scrollmap.left_scroll.removeEventListener(MouseEvent.MOUSE_OUT,this.scrollOut);
         this.bSys.ui.scrollmap.right_scroll.removeEventListener(MouseEvent.MOUSE_OVER,this.rightScrollOver);
         this.bSys.ui.scrollmap.right_scroll.removeEventListener(MouseEvent.MOUSE_OUT,this.scrollOut);
      }
      
      private function scrollX(param1:int) : *
      {
         this.mGF.contSCROLL.x = Math.min(Math.max(this.mGF.contSCROLL.x + param1 * this._scroll_accel,-(this.area_width - this.screen_width)),0);
         this._scroll_accel *= 1.05;
      }
      
      private function scrollUpdate() : *
      {
         if(Boolean(this._left_scroll_flag) || Boolean(this.mGF.keyMgr.getKeyHold().KEY_LEFT) || Boolean(this.mGF.keyMgr.getKeyHold().KEY_A))
         {
            this.scrollX(5);
         }
         else if(Boolean(this._right_scroll_flag) || Boolean(this.mGF.keyMgr.getKeyHold().KEY_RIGHT) || Boolean(this.mGF.keyMgr.getKeyHold().KEY_D))
         {
            this.scrollX(-5);
         }
         else
         {
            this._scroll_accel = 1;
         }
      }
      
      private function leftScrollOver(param1:MouseEvent) : void
      {
         this._left_scroll_flag = true;
      }
      
      private function rightScrollOver(param1:MouseEvent) : void
      {
         this._right_scroll_flag = true;
      }
      
      private function scrollOut(param1:MouseEvent) : void
      {
         this._scroll_accel = 1;
         this._left_scroll_flag = false;
         this._right_scroll_flag = false;
      }
      
      private function fogUpdate() : *
      {
         if(this.bSys.x_fog > this.fog_distance + this.fog.x)
         {
            this._fog_move_x = this.bSys.x_fog;
         }
         if(this._fog_move_x > this.fog_distance + this.fog.x)
         {
            this.fog.x += 10;
         }
      }
      
      private function spawnSnowBall(param1:int = 100, param2:int = 0) : *
      {
         var _loc3_:* = new snow_particle_mc();
         _loc3_.initialise(this.mGF,this,param1,param2);
      }
      
      private function spawnRainDrop(param1:int = 100, param2:int = 0) : *
      {
         var _loc3_:* = new rain_drop_mc();
         _loc3_.initialise(this.mGF,this,param1,param2);
      }
      
      private function spawnRainDrop2(param1:int = 100, param2:int = 0) : *
      {
         var _loc3_:* = new blood_drop_mc();
         _loc3_.initialise(this.mGF,this,param1,param2);
      }
      
      private function weatherUpdate() : *
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         if(this.mGF.isPaused)
         {
            return;
         }
         this._counter_delay = Math.max(this._counter_delay - 1,0);
         if(this.weather_effect == 1)
         {
            if(this._counter_delay <= 0)
            {
               this._counter_delay = 2 * Math.random();
               this.spawnSnowBall(Math.random() * this.screen_width,-10);
            }
         }
         else if(this.weather_effect == 2)
         {
            if(this._counter_delay <= 0)
            {
               this._counter_delay = 6;
               _loc1_ = 0;
               _loc1_ = 0;
               while(_loc1_ < 200)
               {
                  this.spawnRainDrop(Math.random() * this.screen_width,Math.random() * 400);
                  _loc1_++;
               }
            }
         }
         else if(this.weather_effect == 3)
         {
            if(this._counter_delay <= 0)
            {
               this._counter_delay = 6;
               _loc2_ = 0;
               _loc2_ = 0;
               while(_loc2_ < 200)
               {
                  this.spawnRainDrop2(Math.random() * this.screen_width,Math.random() * 400);
                  _loc2_++;
               }
            }
         }
      }
      
      public function update() : *
      {
         this.fogUpdate();
         this.weatherUpdate();
         this.scrollUpdate();
      }
   }
}

